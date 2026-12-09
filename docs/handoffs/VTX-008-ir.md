# Engineering handoff — VTX-008, typed IR and verifier

Task ID: VTX-008
Primary: Claude (Claude Code)
Reviewer: ChatGPT
Branch: `feat/VTX-008-ir`
Base SHA: see `orchestration/tasks/board.json`, field `base_sha` of VTX-008
Head SHA: see `orchestration/tasks/board.json`, field `head_sha` of VTX-008 (the commit that holds the code; this file is committed after it)
Status: `independent_review`

## Scope and acceptance criteria
Board, as split by pull request #23: "IR data structures with a closed operation set, a deterministic textual dump and the verifier: basic blocks, operations, branches, calls and typed slots; a negative test for every verifier rule."

In scope: `compiler/ir/`.
Out of scope: lowering from a checked program (VTX-018, in `compiler/ir/lower/`) and code generation (VTX-009).

## Specification and ADR references
- `docs/architecture/compiler.md`: "Initial IR", and the second item of "Bootstrap implementation contract".
- Specification sections 4.2 (operators and their types), 5.1 (arithmetic), 5.2 (traps), 4.4 (the entry point) and 6.3 (status 3 for a verification failure).
- ADR-0005 (traps).
- The four points agreed in the review of pull request #9 and again in #23: division and remainder carry their traps; the operation set is closed here; a value does not leave its block; every block has a terminator.

## Implementation and files changed
| File | Contents |
| --- | --- |
| `compiler/ir/mod.rs` | The data structures, and in the module documentation what each construct means |
| `compiler/ir/verify.rs` | `verify`, `Verified`, `VerifyError`, `Place`, `Problem` |
| `compiler/ir/initialization.rs` | Which loads may come before every store to their slot |
| `compiler/ir/text.rs` | `Display` for a program and for the four kinds of name |
| `compiler/ir/tests/` | 68 tests in five files, with helpers that build IR one line for each instruction |
| `compiler/ir/lower/mod.rs` | A stub with documentation only, so that VTX-018 can work inside its own path; `mod.rs` declares it |

### The interface
```rust
pub enum Type { I64, Bool }
pub struct FunctionId(pub usize);   // index in Program::functions
pub struct BlockId(pub usize);      // index in Function::blocks
pub struct SlotId(pub usize);       // index in Function::slots
pub struct ValueId(pub usize);      // given by the defining instruction

pub struct Program { pub functions: Vec<Function>, pub entry: FunctionId }
pub struct Function {
    pub name: String,
    pub parameter_count: usize,     // the first slots are the parameters
    pub return_type: Type,
    pub slots: Vec<Type>,
    pub blocks: Vec<Block>,         // the function starts at the first
}
impl Function { pub fn parameters(&self) -> &[Type]; pub fn value_count(&self) -> usize; }
pub struct Block { pub instructions: Vec<Instruction>, pub terminator: Terminator }
pub enum Instruction {
    Define { result: ValueId, operation: Operation },
    Store { slot: SlotId, value: ValueId },
}
pub enum Operation {
    Integer(i64), Boolean(bool), Load(SlotId),
    Unary { operator: UnaryOperator, operand: ValueId },
    Binary { operator: BinaryOperator, left: ValueId, right: ValueId },
    Call { function: FunctionId, arguments: Vec<ValueId> },
}
pub enum UnaryOperator { Negate, Not }
pub enum BinaryOperator { Add, Subtract, Multiply, Divide, Remainder,
                          Equal, NotEqual, Less, LessEqual, Greater, GreaterEqual }
pub enum Terminator {
    Jump(BlockId),
    Branch { condition: ValueId, if_true: BlockId, if_false: BlockId },
    Return(ValueId),
}

pub fn verify(program: &Program) -> Result<Verified<'_>, Vec<VerifyError>>;
impl<'a> Verified<'a> { pub fn program(self) -> &'a Program; }
pub struct VerifyError { pub place: Place, pub problem: Problem }   // Display
```

### The rules the verifier checks
| Rule | `Problem` |
| --- | --- |
| The entry names a function | `UnknownEntry` |
| The entry takes no argument and returns `i64` | `EntrySignature` |
| Function names are all different | `DuplicateName` |
| A function has a slot for each parameter | `MissingParameterSlots` |
| A function has at least one block | `NoBlocks` |
| Result names are the numbers below `value_count()` | `ResultOutOfRange` |
| each given once in the function | `DuplicateResult` |
| An operand is defined earlier in the same block | `UndefinedValue` |
| A slot, a block or a function that is named exists | `UnknownSlot`, `UnknownBlock`, `UnknownFunction` |
| Operands, stored values, arguments, conditions and returned values have the required type | `WrongType` |
| A call passes as many arguments as the function has parameters | `WrongArgumentCount` |
| A slot is loaded only where every way from the start has stored to it | `UninitializedSlot` |

Types are checked in every block. Initialisation is checked in the blocks that can be reached, and only reachable predecessors count as ways in, as the architecture contract says.
All broken rules are reported, in the order of the program. A value whose definition is wrong has no type, so it causes no second error.

## Decisions (accepted vs proposed)
Accepted before this task (pull requests #9 and #23): the four points listed under "Specification and ADR references".

Proposed here, for the reviewer to rule on. Numbers 1 to 6 bind VTX-009.

1. **A value does not leave its block**, written as an explicit restriction of the v0.1 IR in `mod.rs` and `verify.rs`, as asked in the review of #23. It is stricter than "definitions dominating uses". A backend may forget every value at the end of a block.
2. **Result names are dense**: in a function with `n` defining instructions they are exactly `0..n`, in any order. A backend can keep one cell for each value at an offset computed from the name, and `Function::value_count()` gives `n`.
3. **Parameters are the first slots.** There is no separate list of parameter types. This matches "callee copies incoming parameters to local slots".
4. **The types of values are not stored.** Each operation fixes the type of its result, and the verifier derives it. Nothing a v0.1 backend does depends on the type of a value: every value is 64 bits and a Bool is 0 or 1.
5. **`Program::entry` names the entry function**, and the verifier requires it to take nothing and return `i64`. The backend's start code calls it; it does not look for a function called `main`.
6. **`Equal` and `NotEqual` take two operands of one type, either type.** There is one pair of operators, not one for each type.
7. **`Verified<'a>` is the proof of verification.** Only `verify` makes one. I suggest that VTX-009's entry point take a `Verified`.
8. **Blocks that cannot be reached are allowed.** The contract speaks of verifying types "even in unreachable blocks", so they may exist. Lowering will not produce them.
9. **No source positions in the IR.** The contract says to keep source ranges attached through lowering. Nothing in v0.1 would read them: traps carry no location (specification 5.2), and a verification failure names an IR place. Adding a side table later does not change the instructions.
10. **No builder and no interpreter here.** The tests build IR from literals, which also lets them build IR that breaks a rule. A builder is shaped by lowering and comes with VTX-018. The contract puts the reference evaluator in "a later task"; I propose it for VTX-018 as well, as the oracle for lowering and for differential tests of VTX-009.
11. **The text**: one line for each instruction, names written `f0`, `b0`, `s0`, `v0`. It is printed for invalid IR too and is not meant to be read back.

## Exact test commands and observed results
Host: Linux 7.0.0-43, x86-64, Rust 1.100.1.

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo test --workspace --locked` | 239 compiler tests (171 before, 68 new) and 3 CLI tests pass |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | clean |
| `python3 -I orchestration/check_board.py` | 18 tasks valid |

What the tests are:

- **Accepted** (14): the smallest program, the factorial program lowered by hand, every operation, calls, loops, a jump to the first block, unreachable blocks, an entry that is not the first function.
- **Rejected** (29): one program for each rule, broken once, asserting the exact place and problem and that it is the only error; each operator with a wrong operand and each operation's result type; no second error from a value whose definition is wrong; the order of several errors.
- **Initialisation** (18): parameters, stores before and after a load, the four cases of a diamond, a store inside a loop, a block that jumps to itself, a loop entered from two places, an unreachable predecessor, and sets of more than 128 slots in one block, across a join and as parameters.
- **Text** (5): the factorial program and one program with every construct, compared with literal text; every error message.
- **Robustness** (2): 20,000 random programs with wrong numbers and types mixed in are checked and printed without a panic and the same way twice (23 accepted, 19,977 rejected); a chain of 200,000 blocks is verified on a 256 KiB stack.

### A second formulation of the initialisation rule
The verifier works forward through the blocks, keeping for each the set of slots that hold something on every way in.
A test works the same rule out another way, one slot at a time: walk from the first block, do not go past a block that stores to the slot, and report the loads before the first store in the blocks reached.
On 20,000 random functions (up to 7 blocks; up to 4 slots, or 65 to 144 in one function of four; with loops, self-loops and unreachable blocks) the two give the same errors in the same order: 6,062 functions with no error, 13,938 with errors, 36,483 loads reported, 5,038 functions with more than 64 slots. The test fails if any of the four counts falls below a floor.

### Mutation check
87 single-change mutations of the four source files, each caught by at least one test: the program rules (7), function rules and counting (8), blocks and terminators (14), names and operands (7), operations and their types (14), calls (7), initialisation (25), text (5). One of them makes the analysis loop for ever, which the runner counts as caught after three minutes.
Three changes that leave every result the same and only cost time are not in the list, because no test here measures time: going through the blocks in the order they stand, not reversing the order of the walk, and counting a first arrival as a change.
The mutation runner is a scratch script and is not part of the repository.

### Scale
One function with `n` local slots and `n` `if` diamonds (`3n + 1` blocks), unoptimised build:

| `n` | Time | Peak memory |
| --- | --- | --- |
| 1,000 | 3 ms | 3 MB |
| 5,000 | 33 ms | 15 MB |
| 10,000 | 58 ms | 45 MB |
| 20,000 | 221 ms | 161 MB |

The two shapes the cross-check found slow (see "Review findings"), after the fix, unoptimised: 10,000 slots with 60,002 blocks in 0.26 s; one block of a million instructions followed by 100,000 small blocks in 0.63 s.
The times are from one run each on a machine that was doing other work, so they show the order of magnitude and no more.

## Skipped tests and why
Nothing is skipped. Nothing here runs generated code, so there is no test that depends on the host.

## Correctness/security review notes
- The verifier and the text never index with a number taken from the IR without a check, and neither recurses.
- The verifier's input is made by the compiler, not by a user, but its size follows the size of the source program. See the first limitation below.
- `Verified` cannot be made outside `verify.rs`, and it borrows the program, so the program cannot change while the proof exists.

## Known limitations and outstanding questions
1. **Memory of the initialisation check is one bit for each slot in each reachable block.** It is the textbook form the contract names. The table above shows the growth: about 1 GB for one function with 50,000 local variables and 50,000 `if` statements. A form that costs memory in proportion to the function exists (a store that dominates the load settles almost every case, with this check as the fallback), and I left it out as an optimisation before conformance.
   Its time is that product for each round over the blocks. A function without loops takes at most two rounds, and a loop adds a round only when a jump back takes a slot away. IR from a source program has at most as many loops inside one another as the nesting limit allows; IR built by hand with many entangled loops can need many rounds.
2. The values defined in a block are kept in a hash map that is cleared for each block.
3. A function's name is printed as it is. Names come from identifiers of the source program, which are ASCII letters, digits and underscores.

## Review findings and resolution
No independent review yet.

### Same-vendor cross-check (before the pull request)
A Claude subagent with fresh context read the code and wrote its own fuzzer in a scratch directory. It is a same-vendor cross-check, **not** an independent review.

By its own account, which I did not rerun: 800,000 random programs, about 150,000 of them accepted and a third with 70 to 100 slots, compared with an oracle it wrote without reading `verify.rs` (the rules checked directly, and initialisation by exploring pairs of a block and a set of slots). No mismatch in accept or reject, nor in the set of loads reported. No false rejection and no panic. It also checked the operator meanings in `mod.rs` against specification sections 4.2, 5.1 and 5.2 and found nothing wrong.

Its findings, each of which I checked:

| Severity | Finding | Disposition |
| --- | --- | --- |
| Medium | The initialisation check kept the blocks still to do on a stack, so a long run of blocks was gone through again for each slot that changed upstream: 10,000 slots and 60,002 blocks took 6.7 s by its measurement | Confirmed, and worse here: 46.9 s in an optimised build. The blocks are now gone through in rounds, each block after the blocks that lead to it. The same input takes 0.07 s optimised |
| Medium | Clearing the map of defined values costs the size the map once had, so one block of a million instructions followed by 100,000 small blocks took 3.1 s | Confirmed (3.1 s). Each block now gets a new map: 0.09 s optimised |
| Medium | Two mutations survived all 65 tests: comparing only the first machine word of two sets, and not giving parameters beyond the 64th their arguments | Confirmed. Added a test with 140 slots across a join and one with 130 parameters, and one random function in four now has 65 to 144 slots. Both mutations are caught |
| Low | `mod.rs` said the verifier rejects any load that could come before every store, though loads in unreachable blocks are not checked; and nothing said that the numbers of slots, values and arguments are unbounded | Fixed in `mod.rs`: what verified IR may hold in unreachable blocks, what a backend may do with them, and that a backend checks the limits of its own encoding |
| Low | The robustness test accepts only 23 of its 20,000 programs | Not changed. That test is for IR that breaks the rules. Accepted programs are covered by the comparison test (6,062 accepted) |

Rewriting the rounds brought two more surviving mutations of my own list to light. One showed that counting a block's first arrival as a change was unnecessary, and it is gone. The other (a change that is never noticed) needed a loop entered from two places to tell the difference; that test is added.

## Next ready tasks and blockers
- VTX-009 (code generation, ChatGPT) can start when this is merged.
- VTX-018 (lowering, Claude) waits for this and for VTX-007.

## Owner approval if applicable
Not required: no decision reserved to the owner is touched.
