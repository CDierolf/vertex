# RFC-0005 — The empty argument list at the nesting limit, and silence on success
Status: Accepted, by the first row of `.claude/skills/vertex-rfc/SKILL.md`, in pull request #134, which adds this record: in force when that pull request merges, and not before. That needs both vendors' approval of its exact final head. Two answers, Q1 and Q2; neither needs the other.
Task: VTX-038
Author: Claude (Claude Code; session vertex-architecture)
Reviewer: which reports and approvals the final head has is on that pull request, not here
Decision authority: delegated agents, both vendors (`GOVERNANCE.md`, "Delegated engineering authority"), since each answer changes what the specification requires. A specification guardian's report comes first. The owner is told and may overrule it.
Form: an RFC, which `GOVERNANCE.md` l.11 asks for where the language's meaning changes. For that reason this record, first written as ADR-0018, moved here before it was in force; the number ADR-0018 stays unused.
Supersedes: none. Q1 amends ADR-0008 N4, and Q2 amends ADR-0010 C5.
Date: 2026-12-31

## Problem and motivation
VTX-011's conformance fixtures, merged in pull request #125, must not assume what the specification leaves open. Two such cases were found while they were written and reviewed, issues #123 and #127. Neither shows a fault in the compiler, and neither blocks v0.1. This section gives the texts as they were before this record.

### Q1: a call without arguments at depth 128
The question: **at a depth of 128, which token carries the error when something too deep follows a call without arguments?**

Section 3.2 said two things that do not fit together for the call `f()` at depth 128:
- "A source file in which a block or an expression is deeper than 128 is a syntax error (N3, N4)." An empty argument list holds no expression, so `f()` is valid there.
- "A level is opened by a token: [...] the `(` of a parenthesised expression or of an argument list [...]", and the error is "at the first token in source order that opens a level deeper than 128". An empty list is not excepted, so the `(` of `f()` opens level 129.

For VTX-011 the coordinator ruled that the first sentence decides, so `f()` is valid there, and two fixtures have it. The fixtures' author disagreed: a compiler written from the second sentence would refuse it (`docs/handoffs/VTX-011-conformance.md`, "Known limitations", 1). Both agree that the position of a later error is open. In `f(); if true { }` at depth 128, the compiler reports the `{`. The second sentence, read by the letter, names the `(` of `f()`.

Q1 settles the position, and removes the words that the disagreement rested on.

### Q2: other lines with status 0
The question: **with status 0, may `vertex check` or `vertex build` write a line to standard error that is neither a diagnostic nor a warning?**

- Section 4.5: "v0.1 has no warnings (S6)." So a warning is excluded.
- Section 6.2 (C5) said that these commands write nothing to standard output. Of standard error it said how a line there is escaped, and that the wording of a line that is not part of a diagnostic is not normative. It did not say when such a line may be written.

So `vertex: wrote out` after a successful build was not excluded. A test cannot tell such a line from a warning in the compiler's own words. VTX-011's runner therefore refuses any line, and has to call that a rule of its own.

### Requirements
1. Every conforming compiler gives the same result for the same source: accepted, or an error of the same kind at the same position (ADR-0008, requirement 2; sections 3.1 and 6.2, O5).
2. No valid program becomes invalid (ADR-0008 N3 and N5).
3. A fixture can test the answer from outside the compiler.
4. Nothing the command does today changes without a reason, this close to v0.1.

## Proposed semantics and examples
- **Q1, option (a).** The `(` of an argument list opens a level unless the next token is `)`. "Next token" is the token after the `(`; line breaks and comments between them do not matter, since inside parentheses a line break is whitespace (section 2.4). At the end of the file there is no `)`, so the `(` opens a level.
- **Q2, option (a).** `check` and `build` write nothing to standard error when they exit with status 0. `--help` and `-h` are not included.

What Q1 gives in a block of depth 128:

| Source | Error at |
| --- | --- |
| `f()` | none |
| `f(); if true { }` | the `{` |
| `x = f() + 1` | the `+` |
| `f(); g(1)` | the `(` of `g(1)` |
| `f(;` and `f(,)` | the `(`, for the nesting, as in `x = (;` |

In a block of depth 127, `f(;` is an error at the `;` and `f(,)` at the `,`, by section 3.1's general rule.

## Grammar/type/ABI/IR impact
`grammar.ebnf` does not change: it states no nesting limit. Nor do the types, the ABI and the IR.

## The texts
The pull request that adds this record puts them in place. Each text replaced occurred once in the specification on `main` at `5ad30dd`, and each new one occurs once now (`check_applied.py`, below).

**Q1: `docs/specification/language-v0.1.md`, section 3.2.** Before:

> A level is opened by a token: the `{` of a block, a unary operator, the `(` of a parenthesised expression or of an argument list, and a binary operator, which opens the level of both its operands.

After:

> A level is opened by a token: the `{` of a block, a unary operator, the `(` of a parenthesised expression, the `(` of an argument list unless the next token is `)` (Q1), and a binary operator, which opens the level of both its operands.

ADR-0008 N4 has the old sentence, and Q1 amends it in the same way.

**Q2: `docs/specification/language-v0.1.md`, section 6.2.** Before:

> `check`, `build` and a usage error write nothing to standard output.

After:

> `check`, `build` and a usage error write nothing to standard output, and `check` and `build` write nothing to standard error when they exit with status 0 (Q2).

ADR-0010 C5 has the old sentence in its specification text, and Q2 amends it in the same way.

**The specification's header, who decided.** Before:

> Decision authority: the delegation in GOVERNANCE.md as it stood when each record was accepted: Claude and ChatGPT for ADR-0002 to ADR-0006 and ADR-0008, the Claude coordinator for ADR-0009, ADR-0010, ADR-0012, ADR-0014 and ADR-0016. Each record names its own.

After:

> Decision authority: the delegation in GOVERNANCE.md as it stood when each record was accepted: Claude and ChatGPT for ADR-0002 to ADR-0006, ADR-0008 and RFC-0005, the Claude coordinator for ADR-0009, ADR-0010, ADR-0012, ADR-0014 and ADR-0016. Each record names its own.

**The specification's header, which records.** Before:

> Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012, ADR-0014 and ADR-0016 in `docs/decisions/`.

After:

> Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012, ADR-0014 and ADR-0016 in `docs/decisions/`, and RFC-0005 in `docs/rfcs/`.

**The specification's introduction, what a rule names.** Before:

> Each rule names the ADR decision it comes from, for example (D1) or (S5); the ADRs hold the reasoning and the rejected alternatives.

After:

> Each rule names the decision it comes from, for example (D1) or (S5); the records hold the reasoning and the rejected alternatives.

**The specification's introduction, a disagreement.** Before:

> Where this document and an ADR disagree, that is a defect to report, not a choice for the implementer.

After:

> Where this document and a record disagree, that is a defect to report, not a choice for the implementer.

**The amended records.** ADR-0008, at the end of N4, and ADR-0010, at the end of C5's status line, say what is amended and point here. Their accepted texts are not edited.

## Alternatives
The columns follow the order of `PILLARS.md`.

### Q1
| Option | Security and correctness | Performance | Developer experience | Maintainability | Independence |
| --- | --- | --- | --- | --- | --- |
| **(a) The `(` of an argument list opens a level unless the next token is `)`** (chosen) | one position for every source, the compiler's | none: the parser already looks at that token | unchanged | one clause in one sentence | a second compiler can match it exactly |
| (b) Only the `(` "of an argument list that has an argument" opens one (issue #123's wording) | one position, but not the compiler's for `f(;` and `f(,)` | none that matters | worse: the error at `;` does not say that the call was too deep | compiler and tests change | as (a) |
| (c) The `(` always opens one, and `f()` at depth 128 is an error | one position; makes valid programs invalid, against N3 | none | refuses programs that hold nothing too deep | the shortest rule; the compiler and two fixtures change | as (a) |
| (d) Leave it | two readings stay | none | unchanged | a gap to explain in the fixtures | two compilers may differ and both conform |

**The strongest case for another option** is (c)'s: a rule about one token, with no exception, is the easiest to state and to implement. CPython 3.13.7 behaves so: it accepts 200 nested parentheses round `1`, and 199 round `f()`. That fits a limit that counts brackets; I did not read its source. But Vertex's limit counts blocks and expressions, not brackets (N1), and N3 and N5 were accepted on that basis.

### Q2
| Option | Security and correctness | Performance | Developer experience | Maintainability | Independence |
| --- | --- | --- | --- | --- | --- |
| **(a) With status 0, `check` and `build` write nothing to standard error** (chosen) | any output means that something is wrong; S6 can be tested | none | scripts can rely on silence; a line such as `wrote out` is given up | one clause; the runner's rule becomes the specification's | a second compiler must be as quiet |
| (b) Leave it open | a warning in other words passes for "another line", so S6 cannot be tested in full | none | a script must not rely on silence | the runner keeps a rule that the text does not give | compilers may differ |
| (c) Allow other lines, but none that looks like a diagnostic | testable in part | none | room for progress lines, which nobody has asked for | needs a definition of "looks like" | as (b) |
| (d) As (a), for `--help` and `-h` too | the same gain, where the product is the usage on standard output | none | none seen | overturns ADR-0010, "Follow-up": "this command's choice" | as (a) |

**The strongest case for another option** is (b)'s: (a) is a promise that is hard to take back. A later version that adds a warning or a progress line can break a script that relies on silence. S6 already makes a warning a decision of its own, and (a) adds only that other lines need one too.

## Rationale
- **Q1.** The limit is on blocks and expressions, so a token should open a level only when one can follow. The token after the `(` decides that. It is also the least that decides it: at the `(` alone, `f()` and `f(1)` look the same. Issue #123's wording needs more, namely whether an argument really follows, and so moves the error in `f(;` away from the call that is too deep.
- **Q2.** Silence is what the command does today, and what `gcc`, `rustc` and `python3 -m py_compile` did for a correct program on the author's machine. It is worth most from the first release on, before anything depends on another line.

**What would change the answers:**
- Q1: a list in a later version that may be empty and where one token does not show it. That version's record would then state the rule for its own lists. RFC-0002 already leaves to its steps' texts how the new constructs count.
- Q2: a line that a user of v0.1 needs on success, or a structured output for tools, which would have its own rules (ADR-0010 C5).

## Safety and failure behavior
- **Q1:** the compiler accepts and refuses the same programs as before, so the nesting limit protects its stack as before.
- **Q2** is about status 0 only. What the command writes when it fails does not change.
- **Outside Q2:** what other software writes in the same process. With `LD_DEBUG=libs`, `check` in a dynamically linked build exits with status 0, and the system's loader has written 3,982 bytes to standard error for it. The official command is linked statically (VTX-035).

## Compatibility and migration
- **For a user of v0.1:** nothing changes. No program becomes valid or invalid, no error moves, and the command writes what it writes today.
- **For a second compiler:** it must report the position in Q1 and be silent under Q2, where the text let it differ before.
- **For the compiler's code:** no change.
- **For VTX-011's fixtures:** no expected result changes. What calls the two cases open can go: an entry in `FIXTURES.md`, two `open:` lines and some words of the runner and its tests. The runner's rule on standard error becomes the specification's. Until this record is in force, no fixture relies on either answer.
- **For a later version:** a warning or any other line on success needs a record that amends Q2.

## Implementation dependencies
None. The compiler does what both answers say, and no code follows.

## Validation
Run by the author on 2026-12-31, on a debug build of `main` at `3c9bfb5`, through `orchestration/capped`. `compiler/` and `tools/` are the same at `5ad30dd`. The outputs are in `vertex-evidence/VTX-038/`, outside the repository, with the scripts; `probe.py` and `probe-123-next-token.py` are in `vertex-evidence/spec-questions/`.

**The texts.** `check_applied.py` reads each pair above from this record. The specification is `main`'s at `5ad30dd` with those six replacements and nothing else, and none of its lines moved.

**Q1.**
- `model_argument_list.py` compares the compiler with a small model of sections 3, 3.1 and 3.2, for each of three wordings. Its input is every run of one to five tokens out of `f 1 ( ) , + * - ;` after `x = `, in blocks of depth 126, 127 and 128: 199,287 sources.

  | Wording | Sources where the first syntax error differs from the compiler's |
  | --- | --- |
  | (a) | 0 |
  | (b) | 534 |
  | (c) | 124 |

  The author wrote the model after reading the parser. So this checks the wording against the compiler, and is not a second opinion on the parser.
- `probe.py` and `probe-123-next-token.py`: the table under "Proposed semantics and examples", and a line break, a comment and the end of the file after `f(`. All as expected.

**Q2.**
- Reading: `tools/cli/src/report.rs` writes to standard error in six places, and the command's start in `tools/cli/xfsz/src/lib.rs` in one. After each the status is 1, 2 or 3.
- `probe_status_0.py`: 14 runs of `check` and `build` in different circumstances, among them unused names, an output that is replaced, closed standard streams and a source read from a pipe; and `check` and `build` of the 134 programs among VTX-011's fixtures that a compiler must accept, 268 runs. Each had status 0 and wrote nothing.
- The command's own tests require silence on success (`assert_success` in `tools/cli/tests/common/mod.rs`).
- `other_tools.sh`: what `gcc`, `rustc` and `python3` do in the two cases. `loader.txt`: the run with `LD_DEBUG`.

## Conformance tests
**Once this record is in force**, a change to `tests/conformance/` can add negative fixtures for Q1: `f(); if true { }`, `x = f() + 1` and `f(;`, each at depth 128. Q2 needs no new fixture, since the runner asks it of every fixture with status 0.

## Open questions
None on Q1 or Q2. Issues #120 and #122 are other questions on the specification, and are not decided here.

## Owner decision
None is asked. The owner is told of the acceptance and may overrule it.
