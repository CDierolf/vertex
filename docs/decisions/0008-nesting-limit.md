# ADR-0008 — Nesting limit
Status: Accepted
Date: 2026-12-08 (proposed and accepted)
Authors: Claude (Claude Code; VTX-006 primary)
Reviewers: ChatGPT (independent design disposition on pull request #18 at `caa577b`: agreed, N1 to N5 accepted for v0.1)
Decision authority (owner or delegated agents): delegated agents, Claude and ChatGPT (GOVERNANCE.md, "Delegated engineering authority")
Decision evidence (PR and reviewed SHA): proposed in pull request #18; reviewed and approved by ChatGPT at `caa577b6151f133014c626ae4ac1e77438416dae`; CI run 48209959164 passed both jobs; merged by ChatGPT as `d50af34`
Supersedes: none

## Context
The specification sets no limit on how deeply a program may nest.
The bootstrap compiler is recursive: the parser descends into parentheses, operands, arguments and blocks, the checker and the lowering pass will walk the tree the same way, and dropping the tree recurses too.

So a source file decides how much stack the compiler uses.
A file that is nothing but `(` repeated, or `1 + 1 + 1 + …`, makes an unbounded compiler overflow its stack.
Rust cannot catch that: the process aborts on a signal, which is none of the exit statuses of section 6.3, and no diagnostic is written.

Measured in the VTX-006 parser, unoptimised build, Rust 1.100.1, x86-64:

| One more level of | Stack used by the parser |
| --- | --- |
| block | 6.9 KiB |
| argument of a call | 6.2 KiB |
| parentheses | 3.6 KiB |
| unary operator | 1.0 KiB |

A thread other than the main one has 2 MiB of stack by default, and that is where tests run.

## Requirements
1. No source file makes the compiler crash; every rejection is a diagnostic with status 1.
2. The rule is deterministic and testable: the same file is accepted or rejected by every build, on every stack size.
3. Later passes may recurse over the tree without a guard of their own.
4. Ordinary programs never meet the limit.
5. The rule can be relaxed later without breaking a program.

## Alternatives
1. **No limit; make every pass and `Drop` iterative.** Meets 1 and 4. It puts an explicit stack into the parser, the checker, the lowering pass and the tree's destructor, for the sake of files nobody writes, and each of those is code where a slip is a crash.
2. **No limit; grow the stack on demand or run the compiler on a very large thread.** The first needs an external crate or `unsafe`, both excluded so far. The second moves the crash further out but keeps it, and makes acceptance depend on the stack size, which fails requirement 2.
3. **A limit that the specification leaves to the implementation.** Simple, but then whether a file is valid Vertex depends on the compiler, and no conformance fixture can cover it.
4. **A limit stated in the specification.** Chosen.

## Decision
- **N1 Depth.** Every block and every expression of a function has a depth. The body of a function has depth 1. A block that is part of a statement is one level deeper than the block that holds the statement. An expression that is part of a statement has the depth of the block that holds the statement. The operand of a unary operator, each operand of a binary operator, the expression inside parentheses and each argument of a call are one level deeper than the expression or call statement they are part of.
- **N2 Lists add no depth.** The statements of a block, the arguments of a call and the clauses of an `else if` chain are side by side. In `if a { } else if b { } else { }` the three blocks have the same depth and so do the two conditions, whatever the length of the chain.
- **N3 Limit.** A source file in which a block or an expression has a depth greater than 128 is rejected.
- **N4 Diagnostic.** The error has kind `syntax` and is reported in the parsing phase. A level is opened by a token: the `{` of a block, a unary operator, the `(` of a parenthesised expression or of an argument list, and a binary operator, which opens the level of both its operands. The error is reported at the first token in source order that opens a level deeper than the limit. **Amended since acceptance** by RFC-0005, Q1: the `(` of an argument list opens a level unless the next token is `)`. N4's text before this note is as it was accepted, and is not edited.
- **N5 Direction.** A later version may raise the limit. It does not lower it.

Binary operators are left-associative, so in `a + b + c` the operand `a + b` is one level below the second `+`, and `a` and `b` two levels below it.
A chain of 128 binary operators of one precedence level is therefore too deep, and the error is at the 128th operator.
Parentheses can make a long chain shallower where it can be regrouped without changing its meaning: split into halves, and those into halves again, its depth grows by two levels for each halving instead of by one level for each operator.

Reading of N4, recorded at acceptance: "the first token in source order that opens a level deeper than the limit" is the first token the parser reads that takes the part of the program read so far beyond the limit. A binary operator is read after its left operand and puts the whole of that operand one level deeper, so it is that token when the deepest part of its left operand was already at the limit. The examples above and the parser agree with this reading.

Stack use is a matter for each pass: the measurements under "Context" are the parser's, reported by its author and not rerun by the reviewer. The checker and the lowering pass each show at their own stack budget that a tree of the greatest depth is safe for them.

## Rationale
- A stated limit is the only alternative that gives every build the same answer for the same file (requirement 2) and lets a fixture pin both sides of it.
- 128 is far beyond what people write, and it is what the measurements allow with room to spare: the deepest accepted file costs the parser about 0.9 MiB in an unoptimised build, under half of the smallest default stack in use.
- Starting low is the safe direction. Raising the limit accepts more programs and breaks none (requirement 5); a limit that started high and had to come down would break programs.
- `syntax` rather than a fourteenth kind: the check belongs to the parsing phase, it is reported under the same "first error" rule as every other syntax error, and the kinds of ADR-0006 O8 stay as they are. The cost is that a tool cannot tell this rejection from a grammar error by kind alone; the message says which it is.
- `else if` chains are excluded from depth (N2) because v0.1 has no other way to write a many-way choice, so long chains are ordinary code. Operator chains are included because the tree for them is genuinely that deep, and every pass recurses into the left operand.

## Consequences and risks
- The parser counts depth and reports the error; no later pass needs a check.
- The syntax tree stores an `else if` chain as a list of clauses, not as nested `if` statements, so that N2 holds for the passes that walk it.
- A sum or a condition of 128 or more terms at one precedence level is rejected. Generated code must group terms with parentheses. This is the one place where the limit can meet a real program, and it is the first candidate if the limit is raised.
- The specification gains a normative number. Changing it is a specification change.
- Risk: the stack figures come from one toolchain. The parser has a test that parses, walks and drops the deepest accepted programs on a 1.5 MiB stack, so a toolchain that needs more fails that test and not a user's build.

## Validation
- Positive fixture: a program with depth exactly 128, in each of the forms of N1, is accepted.
- Negative fixtures: one level more is rejected with `syntax` at the position N4 gives, for a block, parentheses, a unary operator, an argument, a right operand and a left operand.
- An `else if` chain of 50,000 clauses is accepted.
- Files with 200,000 levels of each form are rejected with a diagnostic and no crash.
- All of these are unit tests of the VTX-006 parser; the two fixtures at the limit also belong in the conformance suite.
